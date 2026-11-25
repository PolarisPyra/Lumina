=== FUN_14003bcc0 14003bcc0

float * FUN_14003bcc0(longlong param_1,float *param_2)

{
  double dVar1;
  double dVar2;
  double dVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float local_res8;
  float local_resc;
  
  param_2[0] = 0.0;
  param_2[1] = 0.0;
  param_2[4] = 0.0;
  param_2[5] = 0.0;
  param_2[2] = 0.0;
  param_2[3] = 0.0;
  param_2[6] = 0.0;
  param_2[7] = 0.0;
  param_2[10] = 0.0;
  param_2[0xb] = 0.0;
  param_2[8] = 0.0;
  param_2[9] = 0.0;
  FUN_1400045c0(param_1 + 0x1e0,&local_res8);
  dVar3 = DAT_1403986e8;
  dVar2 = DAT_140398678;
  dVar1 = *(double *)(param_1 + 0x1c0);
  local_res8 = local_res8 - DAT_140398794;
  local_resc = local_resc - DAT_140398794;
  fVar6 = (float)((double)local_res8 * (double)(float)*(double *)(param_1 + 0x1b8) +
                 (DAT_140398678 - (double)(float)*(double *)(param_1 + 0x1b8)) * DAT_1403986e8);
  *param_2 = fVar6;
  fVar4 = DAT_140398758;
  fVar6 = fVar6 - DAT_140398758;
  fVar5 = (float)((dVar2 - (double)(float)dVar1) * (double)local_resc + (double)(float)dVar1 * dVar3
                 );
  param_2[1] = fVar5;
  param_2[2] = fVar6;
  param_2[3] = fVar5 - fVar4;
  param_2[4] = 10.0;
  param_2[5] = 10.0;
  fVar5 = (float)((dVar2 - (double)(float)*(double *)(param_1 + 0x1d0)) * (double)local_resc +
                 (double)(float)*(double *)(param_1 + 0x1d0) * dVar3);
  fVar6 = (float)((double)local_res8 * (double)(float)*(double *)(param_1 + 0x1c8) +
                 (dVar2 - (double)(float)*(double *)(param_1 + 0x1c8)) * dVar3);
  param_2[7] = fVar5;
  param_2[6] = fVar6;
  param_2[8] = fVar6 - fVar4;
  param_2[9] = fVar5 - fVar4;
  param_2[10] = 10.0;
  param_2[0xb] = 10.0;
  return param_2;
}


=== FUN_1400045c0 1400045c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

float * FUN_1400045c0(longlong param_1,float *param_2)

{
  uint uVar1;
  float fVar2;
  float fVar3;
  undefined1 auStack_58 [32];
  tagRECT local_38;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  local_38.left = 0;
  local_38.top = 0;
  local_38.right = 0;
  local_38.bottom = 0;
  GetClientRect(*(HWND *)(param_1 + 0x40),&local_38);
  uVar1 = GetDpiForWindow(*(undefined8 *)(param_1 + 0x40));
  fVar3 = (float)uVar1 / DAT_1403987c8;
  fVar2 = floorf((float)(local_38.right - local_38.left) / fVar3);
  *param_2 = fVar2;
  fVar2 = floorf((float)(local_38.bottom - local_38.top) / fVar3);
  param_2[1] = fVar2;
  return param_2;
}


=== FUN_140004430 140004430

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong * FUN_140004430(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined4 uVar6;
  int iVar7;
  int iVar8;
  undefined1 auStack_88 [32];
  undefined8 local_68;
  longlong **local_60;
  longlong *local_50;
  longlong *local_48;
  tagRECT local_40;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  plVar3 = (longlong *)(param_1 + 0xe8);
  local_40.left = 0;
  local_40.top = 0;
  local_40.right = 0;
  local_40.bottom = 0;
  local_50 = param_2;
  GetClientRect(*(HWND *)(param_1 + 0x40),&local_40);
  if (*plVar3 == 0) {
    iVar7 = local_40.right - local_40.left;
    iVar8 = local_40.bottom - local_40.top;
    local_48 = (longlong *)FUN_1400f3188(0x28);
    if (local_48 == (longlong *)0x0) {
      local_48 = (longlong *)0x0;
    }
    else {
      local_50 = (longlong *)0x0;
      *local_48 = 0;
      local_48[1] = 0;
      *(undefined4 *)(local_48 + 1) = 1;
      *(undefined4 *)((longlong)local_48 + 0xc) = 1;
      *local_48 = (longlong)std::_Ref_count_obj2<Gdiplus::Bitmap>::vftable;
      local_48[2] = (longlong)Gdiplus::Bitmap::vftable;
      local_60 = &local_50;
      local_68 = 0;
      uVar6 = GdipCreateBitmapFromScan0(iVar7,iVar8,0,0x26200a);
      *(undefined4 *)(local_48 + 4) = uVar6;
      local_48[3] = (longlong)local_50;
    }
    local_50 = local_48 + 2;
    FUN_140004910(plVar3,&local_50);
    plVar5 = local_48;
    if (local_48 != (longlong *)0x0) {
      LOCK();
      plVar1 = local_48 + 1;
      lVar4 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*local_48)(local_48);
        LOCK();
        piVar2 = (int *)((longlong)plVar5 + 0xc);
        iVar7 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
  }
  *param_2 = 0;
  param_2[1] = 0;
  if (*(longlong *)(param_1 + 0xf0) != 0) {
    LOCK();
    piVar2 = (int *)(*(longlong *)(param_1 + 0xf0) + 8);
    *piVar2 = *piVar2 + 1;
    UNLOCK();
  }
  *param_2 = *plVar3;
  param_2[1] = *(longlong *)(param_1 + 0xf0);
  return param_2;
}


