=== FUN_1400de520 1400de520

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400de520(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined8 uVar6;
  undefined1 auStack_7e8 [32];
  undefined8 local_7c8;
  undefined8 uStack_7c0;
  undefined8 local_7b8;
  undefined8 uStack_7b0;
  longlong *local_7a8;
  undefined **local_798 [53];
  undefined **local_5f0 [30];
  undefined **local_500 [30];
  undefined1 local_410 [232];
  undefined **local_328 [30];
  undefined **local_238 [30];
  undefined1 local_148 [280];
  HICON local_30;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_7e8;
  FUN_140048ee0(*(undefined8 *)(*(longlong *)(param_1 + 0xe8) + 0x180));
  local_7b8 = 0;
  uStack_7b0 = 0;
  local_7a8 = (longlong *)0x0;
  lVar4 = *(longlong *)(param_1 + 0xe8);
  if (*(longlong *)(lVar4 + 0x188) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x188) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_7c8 = *(undefined8 *)(lVar4 + 0x180);
  uStack_7c0 = *(undefined8 *)(lVar4 + 0x188);
  FUN_1400237f0(&local_7b8,&local_7c8);
  FUN_1402d2e00(local_798,0,0x780);
  plVar5 = (longlong *)FUN_14010423c();
  uVar6 = 0;
  if (plVar5 != (longlong *)0x0) {
    uVar6 = (**(code **)(*plVar5 + 0xe8))(plVar5);
  }
  FUN_14002bb20(local_798,&local_7b8,uVar6);
  FUN_1400ff748(local_798);
  local_798[0] = CDialogConvertToImage::vftable;
  DestroyIcon(local_30);
  FUN_14008d640(local_148);
  local_238[0] = CDarkButton::vftable;
  FUN_140128d5c(local_238);
  local_328[0] = CDarkButton::vftable;
  FUN_140128d5c(local_328);
  FUN_140128e24(local_410);
  local_500[0] = CDarkButton::vftable;
  FUN_140128d5c(local_500);
  local_5f0[0] = CDarkButton::vftable;
  FUN_140128d5c(local_5f0);
  FUN_140004cf0(local_798);
  plVar5 = local_7a8;
  if (local_7a8 != (longlong *)0x0) {
    LOCK();
    plVar2 = local_7a8 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*local_7a8)(local_7a8);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  return;
}


