=== FUN_14000db10 14000db10

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined1 *
FUN_14000db10(longlong param_1,undefined1 *param_2,undefined4 param_3,undefined4 param_4,
             longlong param_5,int param_6,char param_7)

{
  undefined8 *puVar1;
  char cVar2;
  undefined8 *puVar3;
  undefined1 auStack_108 [32];
  undefined4 local_e8;
  longlong local_e0;
  undefined4 local_d4;
  undefined4 local_d0;
  undefined4 uStack_cc;
  undefined4 uStack_c8;
  undefined4 uStack_c4;
  undefined8 local_c0;
  undefined4 local_b8;
  undefined1 *local_a8;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined4 local_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_108;
  *param_2 = 0;
  *(undefined8 *)(param_2 + 4) = 0;
  *(undefined8 *)(param_2 + 0xc) = 0;
  *(undefined8 *)(param_2 + 0x14) = 0;
  *(undefined8 *)(param_2 + 0x1c) = 0;
  *(undefined8 *)(param_2 + 0x24) = 0;
  *(undefined8 *)(param_2 + 0x2c) = 0;
  *(undefined8 *)(param_2 + 0x34) = 0;
  *(undefined8 *)(param_2 + 0x3c) = 0;
  *(undefined8 *)(param_2 + 0x44) = 0;
  *(undefined8 *)(param_2 + 0x50) = 0;
  *(undefined8 *)(param_2 + 0x58) = 0;
  local_d4 = 1;
  local_98 = 0;
  uStack_90 = 0;
  local_88 = 0;
  uStack_80 = 0;
  local_78 = 0;
  uStack_70 = 0;
  local_68 = 0;
  local_60 = 0;
  if (*(longlong *)(param_1 + 8) == 0) {
    return param_2;
  }
  if (*(longlong *)(param_1 + 0x20) == 0) {
    return param_2;
  }
  local_a8 = param_2;
  cVar2 = FUN_14001b080(0,*(longlong *)(param_1 + 8),&local_98);
  if (cVar2 == '\0') {
    return param_2;
  }
  FUN_140010460(param_1,&local_d0,param_3,param_4);
  *(undefined4 *)(param_2 + 4) = local_d0;
  *(undefined4 *)(param_2 + 8) = uStack_cc;
  *(undefined4 *)(param_2 + 0xc) = uStack_c8;
  *(undefined4 *)(param_2 + 0x10) = uStack_c4;
  *(undefined8 *)(param_2 + 0x14) = local_c0;
  *(undefined4 *)(param_2 + 0x1c) = local_b8;
  *(undefined4 *)(param_2 + 0x30) = param_3;
  *(undefined4 *)(param_2 + 0x34) = param_4;
  local_e8 = param_4;
  cVar2 = FUN_14001f8b0(param_1,&local_98,param_2,param_3);
  if (cVar2 != '\0') {
    return param_2;
  }
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x30) != '\0') {
    return param_2;
  }
  if ((param_7 == '\0') &&
     (local_e8 = param_4, cVar2 = FUN_14001fc10(param_1,&local_98,param_2,param_3), cVar2 != '\0'))
  {
    return param_2;
  }
  puVar1 = *(undefined8 **)(*(longlong *)(param_1 + 0x20) + 0x208);
  for (puVar3 = *(undefined8 **)(*(longlong *)(param_1 + 0x20) + 0x200); puVar3 != puVar1;
      puVar3 = puVar3 + 2) {
    local_e8 = param_4;
    cVar2 = (**(code **)(*(longlong *)*puVar3 + 0x10))
                      ((longlong *)*puVar3,&local_98,param_2,param_3);
    if (cVar2 != '\0') {
      return param_2;
    }
  }
  if (param_6 == 8) {
    if (*(char *)(param_5 + 8) != '\0') {
      local_e0 = 0;
      local_e8 = param_4;
      cVar2 = FUN_14001e2d0(param_1,&local_98,param_2,param_3);
      if (cVar2 != '\0') {
        return param_2;
      }
      if (*(char *)(param_5 + 8) != '\0') {
        local_e0 = 0;
        local_e8 = param_4;
        cVar2 = FUN_14001d400(param_1,&local_98,param_2,param_3);
        if (cVar2 != '\0') {
          return param_2;
        }
      }
    }
    if ((*(char *)(param_5 + 10) != '\0') &&
       (local_e8 = param_4, cVar2 = FUN_14001ef70(param_1,&local_98,param_2,param_3), cVar2 != '\0')
       ) {
      return param_2;
    }
    if (*(char *)(param_5 + 9) != '\0') {
      local_e0 = 0;
      local_e8 = param_4;
      cVar2 = FUN_14001e7c0(param_1,&local_98,param_2,param_3);
      if (cVar2 != '\0') {
        return param_2;
      }
    }
    local_e0 = param_5;
    local_e8 = param_4;
    cVar2 = FUN_14001bcf0(param_1,&local_98,param_2,param_3);
    if (cVar2 != '\0') {
      return param_2;
    }
    local_e0 = param_5;
    local_e8 = param_4;
    cVar2 = FUN_14001c8c0(param_1,&local_98,param_2,param_3);
    if (cVar2 != '\0') {
      return param_2;
    }
    if (*(char *)(param_5 + 7) != '\0') {
      local_e0 = 0;
      local_e8 = param_4;
      cVar2 = FUN_14001cfb0(param_1,&local_98,param_2,param_3);
      if (cVar2 != '\0') {
        return param_2;
      }
    }
    if ((*(char *)(param_5 + 10) != '\0') &&
       (local_e8 = param_4, cVar2 = FUN_14001ddd0(param_1,&local_98,param_2,param_3), cVar2 != '\0')
       ) {
      return param_2;
    }
    if (*(char *)(param_5 + 9) == '\0') goto LAB_14000e1df;
    local_e0 = 0;
    local_e8 = param_4;
    cVar2 = FUN_14001d7e0(param_1,&local_98,param_2,param_3);
  }
  else {
    if (param_6 == 9) {
      if (*(char *)(param_5 + 9) != '\0') {
        local_e0 = 0;
        local_e8 = param_4;
        cVar2 = FUN_14001e7c0(param_1,&local_98,param_2,param_3);
        if (cVar2 != '\0') {
          return param_2;
        }
        if (*(char *)(param_5 + 9) != '\0') {
          local_e0 = 0;
          local_e8 = param_4;
          cVar2 = FUN_14001d7e0(param_1,&local_98,param_2,param_3);
          if (cVar2 != '\0') {
            return param_2;
          }
        }
      }
      if ((*(char *)(param_5 + 10) != '\0') &&
         (local_e8 = param_4, cVar2 = FUN_14001ef70(param_1,&local_98,param_2,param_3),
         cVar2 != '\0')) {
        return param_2;
      }
      if (*(char *)(param_5 + 8) != '\0') {
        local_e0 = 0;
        local_e8 = param_4;
        cVar2 = FUN_14001e2d0(param_1,&local_98,param_2,param_3);
        if (cVar2 != '\0') {
          return param_2;
        }
      }
      local_e0 = param_5;
      local_e8 = param_4;
      cVar2 = FUN_14001bcf0(param_1,&local_98,param_2,param_3);
      if (cVar2 != '\0') {
        return param_2;
      }
      local_e0 = param_5;
      local_e8 = param_4;
      cVar2 = FUN_14001c8c0(param_1,&local_98,param_2,param_3);
      if (cVar2 != '\0') {
        return param_2;
      }
      if (*(char *)(param_5 + 7) != '\0') {
        local_e0 = 0;
        local_e8 = param_4;
        cVar2 = FUN_14001cfb0(param_1,&local_98,param_2,param_3);
        if (cVar2 != '\0') {
          return param_2;
        }
      }
      if (*(char *)(param_5 + 10) != '\0') {
        local_e8 = param_4;
        cVar2 = FUN_14001ddd0(param_1,&local_98,param_2,param_3);
LAB_14000e1b4:
        if (cVar2 != '\0') {
          return param_2;
        }
      }
    }
    else {
      if (param_6 == 10) {
        if ((*(char *)(param_5 + 10) != '\0') &&
           (local_e8 = param_4, cVar2 = FUN_14001ef70(param_1,&local_98,param_2,param_3),
           cVar2 != '\0')) {
          return param_2;
        }
        if ((*(char *)(param_5 + 10) != '\0') &&
           (local_e8 = param_4, cVar2 = FUN_14001ddd0(param_1,&local_98,param_2,param_3),
           cVar2 != '\0')) {
          return param_2;
        }
        if (*(char *)(param_5 + 9) != '\0') {
          local_e0 = 0;
          local_e8 = param_4;
          cVar2 = FUN_14001e7c0(param_1,&local_98,param_2,param_3);
          if (cVar2 != '\0') {
            return param_2;
          }
        }
        if (*(char *)(param_5 + 8) != '\0') {
          local_e0 = 0;
          local_e8 = param_4;
          cVar2 = FUN_14001e2d0(param_1,&local_98,param_2,param_3);
          if (cVar2 != '\0') {
            return param_2;
          }
        }
        local_e0 = param_5;
        local_e8 = param_4;
        cVar2 = FUN_14001bcf0(param_1,&local_98,param_2,param_3);
        if (cVar2 != '\0') {
          return param_2;
        }
        local_e0 = param_5;
        local_e8 = param_4;
        cVar2 = FUN_14001c8c0(param_1,&local_98,param_2,param_3);
        if (cVar2 != '\0') {
          return param_2;
        }
        if (*(char *)(param_5 + 7) != '\0') {
          local_e0 = 0;
          local_e8 = param_4;
          cVar2 = FUN_14001cfb0(param_1,&local_98,param_2,param_3);
LAB_14000e189:
          if (cVar2 != '\0') {
            return param_2;
          }
        }
      }
      else {
        if ((*(char *)(param_5 + 10) != '\0') &&
           (local_e8 = param_4, cVar2 = FUN_14001ef70(param_1,&local_98,param_2,param_3),
           cVar2 != '\0')) {
          return param_2;
        }
        if (*(char *)(param_5 + 9) != '\0') {
          local_e0 = 0;
          local_e8 = param_4;
          cVar2 = FUN_14001e7c0(param_1,&local_98,param_2,param_3);
          if (cVar2 != '\0') {
            return param_2;
          }
        }
        if (*(char *)(param_5 + 8) != '\0') {
          local_e0 = 0;
          local_e8 = param_4;
          cVar2 = FUN_14001e2d0(param_1,&local_98,param_2,param_3);
          if (cVar2 != '\0') {
            return param_2;
          }
        }
        local_e0 = param_5;
        local_e8 = param_4;
        cVar2 = FUN_14001bcf0(param_1,&local_98,param_2,param_3);
        if (cVar2 != '\0') {
          return param_2;
        }
        local_e0 = param_5;
        local_e8 = param_4;
        cVar2 = FUN_14001c8c0(param_1,&local_98,param_2,param_3);
        if (cVar2 != '\0') {
          return param_2;
        }
        if (*(char *)(param_5 + 7) != '\0') {
          local_e0 = 0;
          local_e8 = param_4;
          cVar2 = FUN_14001cfb0(param_1,&local_98,param_2,param_3);
          if (cVar2 != '\0') {
            return param_2;
          }
        }
        if (*(char *)(param_5 + 10) != '\0') {
          local_e8 = param_4;
          cVar2 = FUN_14001ddd0(param_1,&local_98,param_2,param_3);
          goto LAB_14000e189;
        }
      }
      if (*(char *)(param_5 + 9) != '\0') {
        local_e0 = 0;
        local_e8 = param_4;
        cVar2 = FUN_14001d7e0(param_1,&local_98,param_2,param_3);
        goto LAB_14000e1b4;
      }
    }
    if (*(char *)(param_5 + 8) == '\0') goto LAB_14000e1df;
    local_e0 = 0;
    local_e8 = param_4;
    cVar2 = FUN_14001d400(param_1,&local_98,param_2,param_3);
  }
  if (cVar2 != '\0') {
    return param_2;
  }
LAB_14000e1df:
  local_e0 = param_5;
  local_e8 = param_4;
  cVar2 = FUN_14001c200(param_1,&local_98,param_2,param_3);
  if (cVar2 == '\0') {
    local_e8 = param_4;
    FUN_14001b550(param_1,&local_98,param_2,param_3);
  }
  return param_2;
}


=== FUN_140010460 140010460

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_140010460(longlong param_1,undefined8 *param_2,float param_3)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong *plVar4;
  char cVar5;
  int iVar6;
  float *pfVar7;
  longlong **pplVar8;
  int iVar9;
  longlong *plVar10;
  float fVar11;
  double dVar12;
  double dVar13;
  float fVar14;
  float fVar15;
  double dVar16;
  undefined1 auStack_108 [32];
  undefined8 local_e8;
  longlong *local_e0;
  longlong local_d8;
  undefined8 local_d0;
  undefined8 uStack_c8;
  undefined8 local_c0;
  undefined8 uStack_b8;
  undefined8 local_b0;
  undefined8 uStack_a8;
  undefined8 local_a0;
  undefined4 local_98;
  int local_90;
  int iStack_8c;
  int iStack_88;
  float fStack_84;
  int local_80;
  int iStack_7c;
  ulonglong local_70;
  
  local_70 = DAT_1403f19c0 ^ (ulonglong)auStack_108;
  iVar9 = 0;
  local_a0 = 0;
  local_98 = 0;
  local_d0 = 0;
  uStack_c8 = 0;
  local_c0 = 0;
  uStack_b8 = 0;
  local_b0 = 0;
  uStack_a8 = 0;
  if (((*(longlong *)(param_1 + 8) == 0) || (lVar3 = *(longlong *)(param_1 + 0x20), lVar3 == 0)) ||
     (local_e8._0_4_ = param_3, local_d8 = param_1,
     cVar5 = FUN_14001b080(param_1,*(longlong *)(param_1 + 8),&local_d0), dVar16 = DAT_140398678,
     cVar5 == '\0')) {
    *param_2 = 0;
    param_2[1] = 0;
    param_2[2] = 0;
    *(undefined4 *)(param_2 + 3) = 0;
  }
  else {
    cVar5 = *(char *)(*(longlong *)(lVar3 + 0x180) + 0xc);
    iVar6 = 0x20;
    if (cVar5 == '\0') {
      iVar6 = 0x10;
    }
    dVar12 = (double)FUN_1402a8ee4();
    if ((int)dVar12 < 1) {
      local_e8._4_4_ = 0;
      iStack_7c = 0;
    }
    else {
      dVar12 = (double)FUN_1402a8ee4();
      iStack_7c = (int)dVar12;
      local_e8._4_4_ = iStack_7c;
    }
    fVar15 = (float)local_e8;
    fVar14 = (float)(int)(-(uint)(cVar5 != '\0') & 0xfffffff0);
    fStack_84 = (float)((((double)(int)(float)local_e8 - (double)(int)local_d0) /
                        ((double)(int)uStack_c8 - (double)(int)local_d0)) * DAT_1403986e0);
    local_e8._0_4_ = fVar14;
    pfVar7 = (float *)&local_e8;
    if (fVar14 <= fStack_84) {
      pfVar7 = &fStack_84;
    }
    fVar14 = (float)iVar6 - DAT_140398620;
    if (*pfVar7 <= (float)iVar6 - DAT_140398620) {
      fVar14 = *pfVar7;
    }
    local_e8._4_4_ = iStack_7c;
    fVar11 = floorf(fVar14);
    local_90 = (int)fVar11;
    iStack_8c = local_90;
    fVar14 = ceilf(fVar14);
    local_e8._0_4_ = 0.0;
    iStack_88 = (int)fVar14;
    fVar15 = (((float)(int)fVar15 - (float)(int)uStack_a8) /
             ((float)(int)local_b0 - (float)(int)uStack_a8)) * DAT_1403987f0;
    local_e0 = (longlong *)CONCAT44(local_e0._4_4_,fVar15);
    pplVar8 = (longlong **)&local_e8;
    if (0.0 <= fVar15) {
      pplVar8 = &local_e0;
    }
    fVar15 = DAT_1403987f0;
    if (*(float *)pplVar8 <= DAT_1403987f0) {
      fVar15 = *(float *)pplVar8;
    }
    fVar15 = floorf(fVar15);
    dVar12 = DAT_140398750;
    local_e8._0_4_ = 0.0;
    local_80 = (int)((double)(int)((double)(int)fVar15 / DAT_1403986d0) * DAT_1403986d0);
    lVar3 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
    local_e0 = *(longlong **)(lVar3 + 0x378);
    plVar10 = *(longlong **)(lVar3 + 0x370);
    iVar6 = iVar9;
    if (plVar10 != local_e0) {
      do {
        if (plVar10[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar10[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        lVar3 = *plVar10;
        plVar4 = (longlong *)plVar10[1];
        fVar15 = *(float *)(lVar3 + 0x20);
        dVar13 = floor(dVar16 * dVar12);
        iVar6 = (int)(dVar13 * (double)((int)fVar15 - (int)(float)local_e8) + (double)iVar9);
        if (local_e8._4_4_ <= iVar6) {
          iVar6 = iVar9;
          if (plVar4 != (longlong *)0x0) {
            LOCK();
            plVar10 = plVar4 + 1;
            lVar3 = *plVar10;
            *(int *)plVar10 = (int)*plVar10 + -1;
            UNLOCK();
            if ((int)lVar3 == 1) {
              (**(code **)*plVar4)(plVar4);
              LOCK();
              piVar1 = (int *)((longlong)plVar4 + 0xc);
              iVar9 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar9 == 1) {
                (**(code **)(*plVar4 + 8))(plVar4);
              }
            }
          }
          break;
        }
        dVar16 = (double)*(int *)(lVar3 + 0x24) / (double)*(int *)(lVar3 + 0x28);
        local_e8._0_4_ = fVar15;
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar4 + 1;
          lVar3 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar3 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar9 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar9 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
        plVar10 = plVar10 + 2;
        iVar9 = iVar6;
      } while (plVar10 != local_e0);
    }
    dVar16 = floor(dVar16 * dVar12);
    iVar9 = local_e8._4_4_;
    dVar12 = floor((double)(local_e8._4_4_ - iVar6) / (double)(int)dVar16);
    lVar3 = *(longlong *)(local_d8 + 8);
    iVar6 = (int)(dVar12 * (double)(int)dVar16 + (double)iVar6);
    dVar16 = (double)FUN_1402a8ee4((double)(iVar9 - iVar6) / (double)**(int **)(lVar3 + 0x38));
    iVar9 = **(int **)(lVar3 + 0x38);
    *param_2 = CONCAT44(iStack_8c,local_90);
    param_2[1] = CONCAT44(fStack_84,iStack_88);
    param_2[2] = CONCAT44(iStack_7c,local_80);
    *(int *)(param_2 + 3) = (int)((double)iVar9 * dVar16 + (double)iVar6);
  }
  return param_2;
}


