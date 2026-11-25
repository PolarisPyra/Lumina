=== FUN_1400d0090 1400d0090

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400d0090(longlong *param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  undefined8 *puVar4;
  longlong *plVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong *plVar8;
  ulonglong uVar9;
  undefined8 ***pppuVar10;
  longlong lVar11;
  longlong lVar12;
  undefined4 uVar13;
  undefined1 auStack_188 [32];
  longlong local_168;
  longlong *local_160;
  undefined8 local_158;
  undefined8 uStack_150;
  undefined8 local_148;
  undefined8 local_140;
  undefined8 local_138;
  undefined8 uStack_130;
  undefined8 local_128;
  undefined8 local_120;
  undefined8 local_118;
  undefined8 uStack_110;
  undefined8 local_108;
  undefined8 local_100;
  undefined1 local_f8 [32];
  undefined1 local_d8 [32];
  undefined1 local_b8 [32];
  longlong local_98;
  longlong lStack_90;
  longlong local_88;
  undefined8 ***local_80;
  longlong lStack_78;
  longlong *local_70;
  ulonglong local_68;
  undefined8 local_60;
  undefined8 uStack_58;
  undefined8 local_50;
  undefined8 uStack_48;
  longlong *local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_188;
  lVar11 = -1;
  lVar12 = -1;
  do {
    lVar12 = lVar12 + 1;
  } while (*(short *)(param_1[9] + lVar12 * 2) != 0);
  local_138 = 0;
  uStack_130 = 0;
  local_128 = 0;
  local_120 = 0;
  FUN_140003b50(&local_138);
  puVar4 = (undefined8 *)FUN_14000c860(&local_138,local_f8);
  lVar12 = param_1[0x30];
  plVar5 = (longlong *)FUN_14010423c();
  if (plVar5 == (longlong *)0x0) {
    uVar6 = 0;
  }
  else {
    uVar6 = (**(code **)(*plVar5 + 0xe8))(plVar5);
  }
  lVar7 = FUN_1400f3188(0x7e88);
  local_168 = lVar7;
  if (lVar7 == 0) {
    plVar5 = (longlong *)0x0;
  }
  else {
    FUN_1402d2e00(lVar7,0,0x7e88);
    local_60 = *puVar4;
    uStack_58 = puVar4[1];
    local_50 = puVar4[2];
    uStack_48 = puVar4[3];
    puVar4[2] = 0;
    puVar4[3] = 7;
    *(undefined2 *)puVar4 = 0;
    plVar5 = (longlong *)FUN_14002b050(lVar7,uVar6,lVar12,&local_60);
  }
  local_40 = plVar5;
  FUN_140002a40(local_f8);
  FUN_140002a40(&local_138);
  lVar12 = (**(code **)(*plVar5 + 0x2d0))(plVar5);
  if (lVar12 == 1) {
    if (*(char *)(param_1[0x30] + 0xc) == '\0') {
      local_98 = 0;
      lStack_90 = 0;
      local_88 = 0;
      if (param_1[0x31] != 0) {
        LOCK();
        piVar1 = (int *)(param_1[0x31] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_168 = param_1[0x30];
      plVar8 = (longlong *)param_1[0x31];
      local_160 = plVar8;
      if (plVar8 == (longlong *)0x0) {
        FUN_140064d90(&local_80,&local_168);
        local_80 = (undefined8 ***)ChuniChartProofreadFilterOutOfField::vftable;
      }
      else {
        LOCK();
        *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
        UNLOCK();
        FUN_140064d90(&local_80,&local_168);
        local_80 = (undefined8 ***)ChuniChartProofreadFilterOutOfField::vftable;
        LOCK();
        plVar2 = plVar8 + 1;
        lVar12 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar12 == 1) {
          (**(code **)*plVar8)(plVar8);
          LOCK();
          piVar1 = (int *)((longlong)plVar8 + 0xc);
          iVar3 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
      FUN_1400675e0(&local_80,lStack_78 + 0x328,&local_98);
      if (local_98 != lStack_90) {
        *(undefined1 *)(param_1[0x30] + 0xc) = 1;
        plVar8 = param_1 + 0x3d;
        if (plVar8 != &local_98) {
          if (*plVar8 != 0) {
            FUN_1400648d0(*plVar8,param_1[0x3e]);
            lVar12 = *plVar8;
            uVar9 = ((param_1[0x3f] - lVar12) / 0x18) * 0x18;
            lVar7 = lVar12;
            if (0xfff < uVar9) {
              lVar7 = *(longlong *)(lVar12 + -8);
              if (0x1f < (lVar12 - lVar7) - 8U) {
                    /* WARNING: Subroutine does not return */
                FUN_1402a2d34(lVar7,uVar9 + 0x27);
              }
            }
            FUN_140004c40(lVar7);
          }
          *plVar8 = local_98;
          param_1[0x3e] = lStack_90;
          param_1[0x3f] = local_88;
          local_98 = 0;
          lStack_90 = 0;
          local_88 = 0;
        }
        plVar8 = (longlong *)FUN_14010423c();
        if (plVar8 == (longlong *)0x0) {
          lVar12 = 0;
        }
        else {
          lVar12 = (**(code **)(*plVar8 + 0xe8))(plVar8);
        }
        plVar8 = (longlong *)(lVar12 + 0x6d90);
        *(longlong **)(lVar12 + 0x7270) = param_1;
        FUN_1400b3a40(param_1[0x3d],param_1[0x3e],(param_1[0x3e] - param_1[0x3d]) / 0x18,plVar8);
        FUN_1400b23c0(plVar8);
        uVar13 = (**(code **)(*plVar8 + 0x448))(plVar8,1,0);
        puVar4 = (undefined8 *)FUN_1400c0ae0(uVar13,&local_168,0x24f);
        FUN_140100198(*puVar4,0x80000030,0);
        LOCK();
        piVar1 = (int *)(local_168 + -8);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 < 2) {
          (**(code **)(**(longlong **)(local_168 + -0x18) + 8))();
        }
      }
      if (local_70 != (longlong *)0x0) {
        LOCK();
        plVar8 = local_70 + 1;
        lVar12 = *plVar8;
        *(int *)plVar8 = (int)*plVar8 + -1;
        UNLOCK();
        if ((int)lVar12 == 1) {
          (**(code **)*local_70)(local_70);
          LOCK();
          piVar1 = (int *)((longlong)local_70 + 0xc);
          iVar3 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*local_70 + 8))(local_70);
          }
        }
      }
      FUN_140064840(&local_98);
    }
    *(undefined1 *)(param_1[0x32] + 0x1c) = 1;
    FUN_1400f0770(param_1[0x32]);
    (**(code **)(*param_1 + 200))(param_1,1);
    plVar8 = (longlong *)FUN_14010423c();
    if (plVar8 == (longlong *)0x0) {
      lVar12 = 0;
    }
    else {
      lVar12 = (**(code **)(*plVar8 + 0xe8))(plVar8);
    }
    uStack_58 = 0;
    local_50 = 0;
    uStack_48 = 7;
    local_60 = 0;
    local_80 = (undefined8 ***)0x0;
    lStack_78 = 0;
    local_70 = (longlong *)0x0;
    local_68 = 0;
    do {
      lVar11 = lVar11 + 1;
    } while (*(short *)(param_1[9] + lVar11 * 2) != 0);
    FUN_140003b50(&local_80,param_1[9],lVar11);
    if ((local_70 != (longlong *)0x0) &&
       (lVar11 = param_1[0x30], *(longlong *)(lVar11 + 0x130) != 0)) {
      puVar4 = (undefined8 *)(lVar11 + 0x120);
      if (7 < *(ulonglong *)(lVar11 + 0x138)) {
        puVar4 = (undefined8 *)*puVar4;
      }
      local_158 = 0;
      uStack_150 = 0;
      local_148 = 0;
      local_140 = 0;
      FUN_140003b50(&local_158,puVar4,*(undefined8 *)(lVar11 + 0x130));
      pppuVar10 = &local_80;
      if (7 < local_68) {
        pppuVar10 = local_80;
      }
      local_118 = 0;
      uStack_110 = 0;
      local_108 = 0;
      local_100 = 0;
      FUN_140003b50(&local_118,pppuVar10,local_70);
      uVar6 = FUN_14000c860(&local_118,local_b8);
      uVar6 = FUN_14000ce10(local_d8,uVar6,&local_158);
      FUN_140003010(&local_60,uVar6);
      FUN_140002a40(local_d8);
      FUN_140002a40(local_b8);
      FUN_140002a40(&local_118);
      FUN_140002a40(&local_158);
    }
    FUN_1400034a0(&local_158,&local_60);
    FUN_14000b2e0(&local_158,param_1 + 0x38);
    FUN_140002a40(&local_80);
    FUN_140002a40(&local_60);
    if (lVar12 != 0) {
      (**(code **)(*(longlong *)(lVar12 + 0x7d20) + 0x748))();
    }
    uVar6 = 1;
  }
  else {
    uVar6 = 0;
  }
  if (plVar5 != (longlong *)0x0) {
    (**(code **)(*plVar5 + 8))(plVar5,1);
  }
  return uVar6;
}


